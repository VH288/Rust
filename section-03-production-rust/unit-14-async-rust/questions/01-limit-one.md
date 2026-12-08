# Run with a limit of one

Start with [bounded_fetch](../src/bin/bounded_fetch.rs). Change `MAX_PENDING` from two to one, keeping the same paths, input order, and one-second request timeout. Before running it, predict which event must happen before `fast/3` can start under each limit.

```sh
cargo run --quiet -p rust-unit-14 --bin bounded_fetch
```

Check that the three outcome lines are unchanged and the last line is now `peak pending: 1`. Explain how the limit affects the wait for `fast/3` even though its line prints last among the requests in both runs. Reason from the available slots rather than assuming an exact elapsed time.
