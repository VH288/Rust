# Mutate a vector, then consume it

Start with a mutable vector containing `1`, `4`, and `7`. Increment each element in place via `iter_mut()`, then sum the updated elements by consuming the vector with `into_iter()`.

**Check:** Print `[2, 5, 8]` before consuming the vector and `15` afterward. Predict why moving the vector print below the sum would fail to compile.
