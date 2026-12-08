# Unit 14 — Async Rust

**Prerequisites:** Unit 06 (`Result` and `?`), Unit 11 (iterators and captures), and Unit 13 (threads, joining, and `Send`).

## What happens at `.await`?

Calling an `async fn` creates a **future**: a value that remembers what the operation needs to do next. A future makes progress when polled. `#[tokio::main]` starts a **runtime** that schedules tasks and listens for events such as readable sockets and expired timers. When a task reaches `.await`, it can continue immediately if the result is ready. Otherwise it yields the worker thread; the runtime can run another task and poll the waiting one again when it is woken. A blocking call such as `std::thread::sleep` would tie up the worker instead.

Awaiting three requests one after another would still be sequential. Spawning a task for each *admitted* request lets their waits overlap. A spawned task can outlive the function that spawned it and can move between worker threads. Here `async move` gives each task its own Reqwest client handle, address, index, and path (a string literal). Cloning the handle shares one connection pool; it does not build another client.

## Walk through the batch

Run [bounded_fetch](src/bin/bounded_fetch.rs) from the workspace root. The example serves its own HTTP requests; it needs loopback access but no public endpoint.

```sh
cargo run --quiet -p rust-unit-14 --bin bounded_fetch
```

1. Bind `127.0.0.1:0` **before** spawning the Axum server. Port `0` asks the OS for an available port; `local_addr()` tells the client which one was assigned. `/fast/{id}` responds with the ID. `/stall` returns a future that never becomes ready, without busy-waiting.
2. Fill two slots in a Tokio `JoinSet` with `fast/1` and `stall`. `join_next().await` removes whichever task finishes first. Only then may `fast/3` take the free slot; it need not wait for the stalled request. This is **backpressure**: when the set is full, the producer stops taking inputs. The peak is the largest `JoinSet::len()` just after insertion. It counts client tasks not yet joined, even if already finished, not threads or open sockets.
3. The shared client bypasses proxies and gives each request one second total, from connecting through reading the body. The stalled request hits that deadline. `is_timeout()` distinguishes it from other errors; a connection failure or an HTTP error from `error_for_status()` is not labeled a timeout. Store each outcome at its input index, then print in input order, not completion order:

   ```text
   fast/1: 1
   stall: timeout
   fast/3: 3
   peak pending: 2
   ```

## Cancellation and task lifetime

A client timeout means **the client stopped waiting**, not that the server stopped working or undid anything. The program owns this particular fixture: after the batch it calls `abort()` on the server task and awaits its handle so the listener stops before exit. Returning from `main` also drops the runtime and any remaining fixture connection tasks. Merely dropping a normal Tokio `JoinHandle` would detach its task, not cancel it.

**Common mistake:** Spawn every input first and then wait for two results at a time. That limits the waiting code, not the number of requests already started. Check for a free slot *before* spawning.

## Practice

1. [Run with a limit of one](questions/01-limit-one.md)
2. [Distinguish an HTTP error from a timeout](questions/02-http-error.md)

**References:** The Rust Programming Language — [Futures and the Async Syntax](https://doc.rust-lang.org/book/ch17-01-futures-and-syntax.html); Tokio — [`JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html).
