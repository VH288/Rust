# Design a two-worker scheme

Start from the per-file word count in [parallel_words](../src/bin/parallel_words.rs). Sketch a design that accepts an arbitrary list of paths and counts words using at most two worker threads. No code is required.

Trace lists of 0, 1, and 10 paths, assuming all files are readable. For each list, show how many workers start, how an idle worker gets more work, and how the program knows when it can return the total. Your trace should account for each input exactly once, return zero for the empty list without blocking, and never exceed two active workers.
