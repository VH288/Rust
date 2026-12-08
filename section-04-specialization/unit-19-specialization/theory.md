# Unit 19 — Specialization project

**Prerequisites:** Unit 07 (library and binary crates), Unit 08 (integration tests), Unit 14 (Tokio and HTTP), and Unit 15 (JSON).

## What changes when you choose a track?

- **Backend:** Clients depend on an HTTP contract, not on how data is stored. This unit builds a catalog where a client can tell a bad request from a missing item by checking the status alone.
- **Embedded:** A microcontroller might have a few KiB of RAM and no operating system. A `#![no_std]` crate uses `core` instead of assuming `std` is available; a fixed-size buffer can keep a sensor loop within its memory budget without a heap.
- **Systems:** A file-processing tool can stream records rather than read an entire file into memory. Measure peak memory on a large input and check that it still produces the same records.
- **WebAssembly:** A Rust module can run computation inside a browser, but the host supplies access to facilities such as the DOM. For an image filter, measure the cost of moving pixels across that boundary as well as the filter itself.
- **Language tooling:** A parser or editor service must cope with unfinished input. A useful check is whether it points to the missing token while still recognizing the next valid statement.

## Guided backend project: one catalog lookup

1. Open the [router](src/lib.rs). `app()` connects `GET /items/{id}` to a handler. Before that handler runs, Axum's `Path<u64>` extractor tries to parse the path segment as an unsigned integer. `oops` cannot be parsed, so Axum sends **400 Bad Request** itself.
2. Trace `1` and `999` through the handler. Both pass extraction, but only `1` has an entry. The handler pairs a status with a `Json` body: **200** with `{"id":1,"name":"Pencil"}`, or **404** with `{"error":"item not found"}`. No database or external service is involved.
3. Run the [server](src/bin/catalog_server.rs) from the workspace root. The binary binds only to loopback, then serves `app()`. If the port is occupied, it reports the bind error rather than switching addresses.

   ```sh
   cargo run -p rust-unit-19 --bin catalog_server
   ```

   In a second terminal, use `curl -i --noproxy '*' http://127.0.0.1:3000/items/1` to see the HTTP status, headers, and body. Replace `1` with `999`, then `oops`. Which request never reaches the handler? Stop the server with Ctrl-C.

4. Read the [HTTP integration test](tests/catalog_http.rs), then run it:

   ```sh
   cargo test -p rust-unit-19 --test catalog_http
   ```

   **Common mistake:** Testing against port 3000 could hit an old copy of the binary. Instead the test binds `127.0.0.1:0`, asks the listener which port the OS assigned, and serves the same `app()` there. It sends real requests and compares parsed JSON values, so object key order doesn't matter.

## Practice

1. [Add a second catalog item](questions/01-second-catalog-item.md)
2. [Choose a track and a measurable constraint](questions/02-choose-a-track.md)

## References

- [Axum: `Path` extraction and rejections](https://docs.rs/axum/0.8/axum/extract/struct.Path.html)
- [The Embedded Rust Book: a `no_std` environment](https://docs.rust-embedded.org/book/intro/no-std.html)
