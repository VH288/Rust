# Unit 13 — Threads and synchronization

**Prerequisites:** Unit 03 (ownership and borrowing), Unit 06 (errors and file I/O), Unit 11 (closures and iterators), and Unit 12 (smart pointers).

## Threads and joining

A thread is a sequence of instructions the operating system can schedule independently. Two threads can make progress in overlapping periods and may run at the same time on different cores. Spawning a thread starts work without waiting for it to finish. Calling `join()` waits for that thread to finish and tells the caller whether it panicked. A read error is not a panic: in this example, the worker sends it as a `Result` instead.

## Channels instead of shared writes

Run [parallel_words](src/bin/parallel_words.rs) from the workspace root with [the first fixture](fixtures/first.txt) and [the second fixture](fixtures/second.txt):

```sh
unit=section-03-production-rust/unit-13-threads-synchronization
cargo run -p rust-unit-13 --bin parallel_words -- "$unit/fixtures/first.txt" "$unit/fixtures/second.txt"
```

1. The main thread spawns one scoped worker per path. `thread::scope` lets the workers borrow those paths because the scope cannot end while the workers are still running.
2. Each worker reads its own file, counts whitespace-separated words, and sends either the count or an error naming the path. `mpsc` means **multiple producers, single consumer**: each worker gets a clone of the sender, but only the main thread receives. Neither worker updates a shared counter.
3. The main thread drops its original sender and joins both workers. Each worker sends at most one message to an unbounded channel, so neither has to wait for space while the main thread joins. The main thread then drains the channel and adds the counts. Messages can arrive in either order; addition doesn't depend on that order. If a read failed, the first error received goes to stderr and the program exits unsuccessfully.
4. On success, the main thread counts the same files sequentially and checks that the totals agree before printing `sequential: 5` and `parallel: 5`. Keep the files unchanged while the example runs: the two passes read them separately.

**Common mistake:** Keep the main thread's sender while iterating over the receiver. After the last message, the iterator waits for more because a sender is still alive. Drop the unused sender before draining the channel. Once every sender is gone and the queue is empty, iteration ends.

## `Send`, `Sync`, `Arc`, and `Mutex`

- `Send` means a value can move to another thread. `Sync` means a shared reference to the value can move to another thread (`T` is `Sync` if `&T` is `Send`). Rust checks these rules when the worker closure captures data.
- `Arc<T>` gives several threads ownership of the same value when `T` supports thread-safe sharing. It protects the reference count, not writes to `T`.
- `Mutex<T>` allows at most one thread to access the protected value at a time. `lock()` waits for access and returns a guard on success; dropping the guard releases the lock. Use `Arc<Mutex<T>>` if threads need both shared ownership and synchronized writes. When work can be split into independent pieces, as with these word counts, send results and combine them in one place instead.

## Bound the number of workers

This example has exactly two inputs, so it can spawn exactly two workers. Spawning one thread for every file in a large input list would let resource use grow with the list: threads need stack space, and concurrent reads can use many file handles and compete for I/O. For arbitrary lists, pick a worker limit and give idle workers more jobs instead of creating a thread for every job.

## Practice

1. [Report worker errors in input order](questions/01-worker-errors.md)
2. [Design a two-worker scheme](questions/02-bounded-workers.md)

**References:** The Rust Programming Language — [Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html); standard library — [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/).
