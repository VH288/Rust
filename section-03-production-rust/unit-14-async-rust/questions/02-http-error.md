# Distinguish an HTTP error from a timeout

Start with [bounded_fetch](../src/bin/bounded_fetch.rs). Add a local `GET /unavailable` route that responds immediately with `503 Service Unavailable`. Append `unavailable` to the input paths and make the report identify the HTTP status without matching error message text. Keep the two-task cap and the stalled route.

```sh
cargo run --quiet -p rust-unit-14 --bin bounded_fetch
```

Check that the original three outcomes still print in input order, followed by `unavailable: HTTP 503` and `peak pending: 2`. Only `stall` should be labeled `timeout`: for which of the two failures did the client actually receive an HTTP response?
