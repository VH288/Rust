# Add a second catalog item

Extend the [catalog lookup](../src/lib.rs) to include item `2`, named `Notebook`. Add a regression case in the [HTTP test](../tests/catalog_http.rs) that requests `/items/2` and checks for status 200 and JSON `{"id":2,"name":"Notebook"}`.

Run `cargo test -p rust-unit-19 --test catalog_http` from the workspace root. The new case must pass **in addition to** the original cases: in particular, `/items/999` must still return 404 and the original error body. A lookup that returns a notebook for every unknown ID should fail your test.
