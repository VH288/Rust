# Build the Rust curriculum in 20 unit phases

## Context

Create the 20-unit Rust curriculum in the study directory, using one execution phase per unit: Phase 01 delivers only Unit 01, and so on through Phase 20. Keep the four original roadmap groupings as study sections for navigation, not as execution phases. Each unit gets its own directory with separate Markdown theory and practice files and separate runnable Rust examples. Finish and verify each unit before beginning the next.

## Repository baseline

The study directory is empty. There is no existing curriculum, Rust manifest, example/test convention, or code to migrate. All paths below are new and relative to the study directory.

## Approach

### Workspace and lesson format

1. Execute phases `01`–`20` in order. Track each unit as its own execution task; a phase is complete only when its unit’s files, workspace membership, README link, and matching verification checkpoint are complete. Do not start later units while writing or verifying the current one. One plan approval covers all 20 phases; advance after each checkpoint without another approval.
2. Phase 01 creates root `Cargo.toml` with a virtual `[workspace]`, `resolver = "3"`, and only the Unit 01 member, plus `.gitignore` containing `/target/`. Keep the Cargo-generated `Cargo.lock`. Create root `README.md` with Rust installation, the study order, `cargo run -p rust-unit-01 --bin hello_cargo`, and the Unit 01 theory link. In every subsequent phase, append only that phase’s workspace member and add its theory link under the appropriate study section. Phase 08 also adds `cargo test -p rust-unit-08` as the first README test command. No unit depends on a later one.
3. Store units in `section-01-fundamentals` (01–06), `section-02-maintainable-rust` (07–12), `section-03-production-rust` (13–16), and `section-04-specialization` (17–20). For each table row, the slug starts with the two-digit execution phase number. The unit directory is `<section>/unit-<slug>/`. Give it a Cargo package named `rust-unit-NN`, `version = "0.1.0"`, `edition = "2024"`, and `publish = false`. No inter-unit dependencies. Each named runnable example has its own `src/bin/<name>.rs`, invoked from the root with `cargo run -p rust-unit-NN --bin <name>`. Supporting modules, fixtures, and Rust tests are listed where needed. Do not duplicate runnable programs in Markdown.
4. Give every unit exactly one `theory.md`: prerequisites, a plain-language explanation of that row’s concepts, a common mistake and its fix, focused run/test commands, links to the unit’s runnable examples and practice files, and one or two official references. Include a short walkthrough for the examples, especially where a concept is better demonstrated than defined. Use short Rust excerpts only when they clarify a point; Rust source holds full runnable examples.
5. Each entry in **Practice files** is its own `questions/NN-<slug>.md`, numbered from `01` in the listed order. Each file has one focused prompt, stated inputs or starting file, and an observable finish condition or prediction to check. Start with the provided example where indicated; learner modifications are not required to verify the delivered repository. Do not include full solutions or deliberately failing tests in the shipped material. Runnable examples show related concepts, not the completed exercise verbatim.

### Study section 1 — Write small programs (execution phases 01–06)

| Phase and unit slug | Theory and runnable examples | Practice files (one each) |
|---|---|---|
| `01-setup-cargo` | Installation, Cargo project anatomy, `new`, `run`, `check`, `fmt`, `clippy`, and the first useful compiler diagnostic. `hello_cargo`: print `Hello, Rust!`. `temperature`: convert the fixed example `25 °C` to `77 °F`. | `hello-message`: change the greeting and predict its exact output. `freezing-point`: change the converter input to `0 °C` and check `32 °F`. |
| `02-types-control-flow` | Bindings, mutability, primitive types, functions, expressions, loops, parsing, `if`, and `match`. `guessing_game`: read guesses from stdin, compare to a fixed teaching target of 42, report `invalid guess`, `too low`, `too high`, or `correct`, and exit cleanly on EOF. | `classify-integer`: write a function returning `negative`, `zero`, or `positive`; try −1, 0, and 1. `bounded-guesses`: limit valid attempts to three; invalid input does not consume an attempt. |
| `03-ownership-borrowing` | Moves, `Copy`, `Clone`, scope, immutable and mutable borrows, and slices. Explain move/borrow errors with compiler diagnostic excerpts, not broken `.rs` files. `borrowed_words`: count words in `&str` without consuming the original `String`; print `words: 2` and then `input: hello Rust` from the original string. `mutable_string`: append `, Rust!` to `Hello` via a `&mut String` and print it. | `predict-move`: predict and explain a move error; repair by borrowing. `first-word-slice`: return `Option<&str>` for the first word; check leading space, Unicode, and empty input. `mutate-in-place`: add a trailing `!` only if missing and demonstrate a second call does not change the string. |
| `04-structs-enums-methods` | Structs, fields, enums, `impl`, `match`, and `Option`. `library_book`: model `Available` versus `CheckedOut`, store borrower in the latter, and demonstrate checkout to Ada then return. Print `available: None`, `checked out: Some("Ada")`, and `available: None`. | `repeat-checkout`: report the original borrower on a rejected second checkout. `display-availability`: provide a display summary with `Available` and `Checked out to Ada` for the two states. |
| `05-collections-strings` | `Vec`, `HashMap`, `String` and `&str`, UTF-8 bytes versus scalar values, and sorting map results. `unicode_lengths`: show that `café` is 5 bytes and 4 Unicode scalar values; do not call these graphemes. `word_counter`: count `pear café pear` with whitespace splitting and print `café: 1` then `pear: 2`. | `unique-in-order`: deduplicate `tea café tea` without reordering its first occurrences. `frequency-ranking`: rank counts descending, breaking ties alphabetically. |
| `06-errors-file-io` | `Result`, `?`, recoverable errors versus panics, command-line arguments, and `read_to_string`. `file_search`: accept `<needle> <file>`, print case-sensitive matches in input order, and return success with no output if no line matches. Print bad arity (`usage:`), empty needle (`empty needle`), or a file error naming the path to stderr with nonzero status. Add `fixtures/search.txt` with lines `Rust is fun`, `Cargo builds crates`, `rust is lowercase`. | `number-matches`: prefix matches with one-based line numbers. `no-match-status`: distinguish no match from missing file and successful match using statuses specified in the prompt (1, 2, and 0 respectively). |

### Study section 2 — Build maintainable Rust (execution phases 07–12)

| Phase and unit slug | Theory and runnable examples | Practice files (one each) |
|---|---|---|
| `07-modules-crates` | Crate/package/module distinctions, visibility, library vs. binary, Cargo dependencies. `search_cli`: build on Unit 06’s interface. Implement `pub fn matching_lines<'a>(text: &'a str, needle: &'a str) -> impl Iterator<Item = &'a str> + 'a` in private `src/matching.rs` by filtering `text.lines()` with a move closure calling `line.contains(needle)`; re-export the function from `src/lib.rs`. The CLI owns argument/I/O errors. Add `fixtures/search.txt` with the same three lines as Unit 06. Explain the signature informally; teach lifetimes in Unit 10 and opaque return types in Unit 09. | `case-insensitive-library`: add a library function for ASCII-insensitive matching and call it from the binary. `visibility-boundary`: move the matching predicate into a private helper and explain what an external caller can import. |
| `08-tests-documentation` | Unit, integration, and doc tests; document public behavior, not implementation. `count_matches`: print `2` for two matching lines in a fixed three-line sample. Add `src/lib.rs` with `pub fn count_matches(text: &str, needle: &str) -> Result<usize, EmptyPattern>` and exported `#[derive(Debug, PartialEq, Eq)] pub struct EmptyPattern;`. Match lines case-sensitively; reject empty needle; empty text gives zero. Put a unit test for empty text and a runnable doc example in `src/lib.rs`; use separate `tests/rejects_empty_pattern.rs` for the public error case. | `repeat-on-one-line`: write a regression test proving two occurrences on one line count as one matching line. `doc-usage`: add a doc example showing case-sensitive behavior. |
| `09-generics-traits` | Generics, trait bounds, `impl Trait`, `dyn Trait`, `Display`, and `From`, with concrete types compared against trait objects. `report_formats`: accept `text` or `json`, select a `Box<dyn ReportFormat>` where `trait ReportFormat { fn render(&self, matches: usize) -> String; }`, and emit `matches=2` or `{"matches":2}` respectively. Use `serde_json = "1"` and its `json!` macro for JSON; explain it fully in Unit 15. Reject unknown or missing formats, rather than defaulting silently. | `generic-display`: write a generic function with a `Display` bound and demonstrate it with an integer and `&str`. `csv-report`: add a third formatter emitting header `matches` and row `2`, each on its own terminated line. |
| `10-lifetimes` | Elision, explicit relationships, structs borrowing from input, and why annotations cannot keep dead data alive. `borrowed_pair`: define `Pair<'a>` containing two `&'a str` values and `fn parse_pair(input: &str) -> Option<Pair<'_>>`; split once on `=`, reject missing separator or empty side, and accept exactly one argument: `name=Rust` → `name: Rust`. On malformed or missing input, print `expected key=value` to stderr and exit nonzero. | `borrowed-key`: extract only the key from valid input without allocating and handle `name=` as invalid. `outlives-input`: predict the error when storing a `Pair` after its input is dropped and show two repairs, keeping the source alive or using owned strings. |
| `11-closures-iterators` | Captures, laziness, `iter`, `iter_mut`, `into_iter`, adapters, and collection. `loop_and_iterator`: use a loop and an iterator chain to double even values from `[1, 2, 3, 4]`; both print `[4, 8]`. `closure_capture`: show a predicate borrowing a threshold, filtering `[1, 4, 7]` down to `[4, 7]`. | `filter-map-lines`: trim and skip empty lines with adapters, preserving original order. `mutate-then-consume`: increment a vector via `iter_mut` and then sum it by consuming it with `into_iter`. |
| `12-smart-pointers` | `Box`, `Rc`, `Arc`, `Weak`, `RefCell`, `Drop`, and why shared ownership is not automatically shared mutation. `boxed_expression`: represent numbers and binary addition/multiplication as recursive enums with `Box`; evaluate `(2 + 3) * 4` to `20`. | `add-subtraction`: add a subtraction node and check an expression yielding a negative result. `pick-an-owner`: choose and justify pointer types for a single-owner tree, shared immutable cross-thread data, and a non-owning back-reference in a single-threaded graph. |

### Study section 3 — Write production Rust (execution phases 13–16)

| Phase and unit slug | Theory and runnable examples | Practice files (one each) |
|---|---|---|
| `13-threads-synchronization` | Threads, joining, channels, `Send`, `Sync`, `Arc`, `Mutex`, and avoiding shared writes. `parallel_words`: take exactly two file paths; use one worker per input, send each count through `std::sync::mpsc`, join both workers, and compare totals with a sequential count. No shared mutable counter. Explain why two teaching workers do not justify spawning unbounded threads. Add `fixtures/first.txt` (`hello Rust`) and `fixtures/second.txt` (`hello from Cargo`). Print `sequential: 5` and `parallel: 5`. Report worker read errors with the path and return nonzero. | `worker-errors`: with two missing files, report both paths in their input order rather than returning only the first error received. `bounded-workers`: design a two-worker scheme for arbitrary files and reason through 0, 1, and 10 inputs. |
| `14-async-rust` | Futures, `async`/`.await`, runtime, task lifetime, timeouts, cancellation, and backpressure. `bounded_fetch`: use Tokio `JoinSet` to run at most two client tasks at once: start two, then launch one more for each completed task. Bind the fixture HTTP server to `127.0.0.1:0` before spawning it; use Axum for `/fast/{id}` (body is the ID) and `/stall` (never resolves). Request `/fast/1`, `/stall`, `/fast/3` with one Reqwest client configured with `no_proxy()` and a total request timeout of one second. Distinguish timeout from other errors, print `fast/1: 1`, `stall: timeout`, `fast/3: 3` in input order, and stop the fixture server when finished. Track the largest `JoinSet::len()` on insertion and print `peak pending: 2`. A client timeout is not a guarantee that remote work stopped. Dependencies: `tokio = { version = "1", features = ["macros", "rt-multi-thread", "net", "time"] }`, `axum = "0.8"`, `reqwest = { version = "0.12", default-features = false }`. | `limit-one`: set the cap to one, explain the order and latency consequences, and preserve the three outcomes. `http-error`: add a fixture route returning `503` and report it separately from a timeout. |
| `15-config-observability` | Serde, versioned config, precedence, validation, `tracing`, and error context. `app_config`: accept `--config <path>` and `--port <value>` in either order, at most once each. Accept JSON fields `version` (required, equals 1) and optional `port` (integer 1–65535 when present), reject unknown fields, and use CLI > file > `8080`. An explicit invalid config is an error even with an override. Write `port=<n>` to stdout and log the selected port source (`cli`, `file`, or `default`) to stderr via `tracing-subscriber`'s `fmt` writer. Errors go to stderr with nonzero status and no selected port output. Add `fixtures/config.json` (`{"version":1,"port":8000}`) and `fixtures/unsupported.json` (`{"version":2}`). Dependencies: `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"`, `tracing = "0.1"`, `tracing-subscriber = "0.3"`. | `precedence-cases`: predict and check default, file-only, and overriding CLI outputs; explain why a bad specified file still errors. `validation-field`: add a nonempty `name` field and check valid, empty, and absent cases; require it when a config file is supplied. |
| `16-performance-api-design` | Release builds, allocation, reproducible measurement, profiling versus benchmarking, API invariants, and SemVer. `trim_benchmark`: compare a version that allocates trimmed strings with one using borrowed slices. Compute total trimmed byte length over `["  rust  ", " CARGO ", " ", " ownership "]`; both produce `18`. Run each 10,000 times, using `std::hint::black_box` on inputs and results and `Instant` for elapsed time; print `bytes per pass: 18` plus both timings. Do not claim a required speedup or present a stopwatch run as a rigorous benchmark. | `allocation-proposal`: identify a needless copy in an earlier example or the allocating baseline; verify results stay equal and record release timings before and after. `api-evolution`: decide whether replacing a `Vec<String>` public return type with an iterator is breaking and propose a migration under SemVer. |

### Study section 4 — Develop expertise (execution phases 17–20)

| Phase and unit slug | Theory and runnable examples | Practice files (one each) |
|---|---|---|
| `17-macros` | `macro_rules!`, repetition, hygiene, built-in derives, procedural macros at a conceptual level, and cases where a function is clearer. `table_assertions`: use a declarative `assert_cases!` macro to check `str::trim` against two `(input, expected)` pairs, with each input evaluated once and shown on failure. Print `all cases passed` only after the assertions pass. | `add-macro-case`: add a tab/newline case, show that an incorrect expected value triggers an assertion, and correct it. `macro-or-function`: compare the macro with a function taking a slice of pairs; identify what the macro actually saves. |
| `18-unsafe-ffi` | Layout, raw-pointer validity and aliasing, safe wrappers, Rust 2024 unsafe extern blocks, `#[repr(C)]`, and Miri’s limits with native FFI. `checked_c_abs`: wrap the host C runtime’s `int abs(int)` with `fn checked_c_abs(value: std::ffi::c_int) -> Option<std::ffi::c_int>`, rejecting `c_int::MIN` before calling C so the result is representable. Use `unsafe extern "C"` and a local safety comment. Print `-7: Some(7)` and `MIN: None`. `split_mut`: implement `fn split_at_mut_checked<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])>` using the checked index, raw pointer, and two disjoint mutable slice ranges; explain zero-length and zero-sized element cases. Demonstrate `[1, 2, 3, 4]` → `[10, 2, 3, 40]` when split at 2, plus `out of bounds: rejected`. State that production code should use `slice::split_at_mut_checked`. | `audit-ffi-boundary`: explain why the minimum-value guard must precede C and add cases for zero and `c_int::MAX`. `audit-disjoint-slices`: predict and check splits at zero, length, and beyond length; explain the non-overlap proof. |
| `19-specialization` | Describe backend, embedded/`no_std`, systems, WebAssembly, and language tooling; give one guided backend project rather than implementing all tracks. `catalog_server`: implement `pub fn app() -> axum::Router` in `src/lib.rs` with one route `GET /items/{id}`. ID `1` returns status 200 and `{"id":1,"name":"Pencil"}`; other unsigned IDs return 404 and `{"error":"item not found"}`; malformed IDs use Axum’s 400 path extraction rejection. Binary binds `127.0.0.1:3000` and reports bind failures; requests stay local and there is no database. Add `tests/catalog_http.rs`, spawning the same router on an ephemeral loopback port and asserting response statuses and JSON for the two specified branches plus 400 on `/items/oops`. Unit dependencies: `axum = "0.8"`, `tokio = { version = "1", features = ["macros", "rt-multi-thread", "net"] }`, `serde_json = "1"`; test dependency `reqwest = { version = "0.12", default-features = false, features = ["json"] }`. | `second-catalog-item`: add ID `2` named `Notebook` and an HTTP regression test without weakening the missing-ID test. `choose-a-track`: design a follow-on with one measurable domain constraint and write how to verify it. |
| `20-maintenance-contribution` | Tutorial: follow a local issue from reproduction to minimal fix, regression test, focused review, and compatibility note; no external account or repository required. `pagination_demo`: use `pub fn page_range(len: usize, offset: usize, limit: usize) -> std::ops::Range<usize>` from `src/lib.rs`; clamp start to `offset.min(len)` and end to `start.saturating_add(limit).min(len)`. Print `2..4` for `(4, 2, usize::MAX)`. Add `tests/pagination_regression.rs` covering that case, `(4, 8, 1)` → `4..4`, and `(4, 2, 0)` → `2..2`. Walk through temporarily replacing `saturating_add` with `+` in the learner’s copy to observe the regression fail, then restoring the fix; ship only the green version. | `empty-collection`: add a test for `(0, 2, 5)` → `0..0` and explain the invariant it protects. `write-a-contribution`: draft a short issue and pull-request description with reproduction, compatibility impact, and exact verification command. |

## Verification — 20 unit checkpoints

Run from the curriculum root. After each unit’s last edit, load the helpers and run only that unit’s numbered checkpoint before starting the next unit. Use Bash, stable Rust with Cargo and edition 2024 support, and a standard linked host Rust target. Cargo may need registry access starting at Unit 09. Units 14 and 19 need loopback sockets, not external services. Keep no verification harness file in the curriculum.

```bash
set -e
run() { cargo run --quiet -p "rust-unit-$1" --bin "$2" -- "${@:3}"; }
expect() {
    local expected=$1 output
    shift
    output=$("$@") && test "$output" = "$expected"
}
rejects() {
    local expected=$1 error
    shift
    if error=$("$@" 2>&1 >/dev/null); then
        printf 'Unexpected success: %s\n' "$*" >&2
        return 1
    fi
    grep -Fq -- "$expected" <<<"$error"
}
layout() (
    shopt -s nullglob
    local unit=$1 example_count=$2 question_count=$3 file
    local -a examples questions
    test -s "$unit/theory.md"
    grep -Fq "$unit/theory.md" README.md
    examples=("$unit"/src/bin/*.rs)
    questions=("$unit"/questions/[0-9][0-9]-*.md)
    test "${#examples[@]}" -eq "$example_count"
    test "${#questions[@]}" -eq "$question_count"
    for file in "${examples[@]}" "${questions[@]}"; do
        test -s "$file"
    done
)
```

Check filenames against that unit’s row when adding its theory links. `layout` takes the exact unit path, example count, and prompt count.

### Phase 01 — Setup and Cargo

```bash
layout section-01-fundamentals/unit-01-setup-cargo 2 2
expect 'Hello, Rust!' run 01 hello_cargo
expect '25 °C = 77 °F' run 01 temperature
```

### Phase 02 — Types and control flow

```bash
layout section-01-fundamentals/unit-02-types-control-flow 1 2
expect $'invalid guess\ntoo low\ntoo high\ncorrect' \
    run 02 guessing_game <<< $'oops\n20\n80\n42'
expect '' run 02 guessing_game </dev/null
```

### Phase 03 — Ownership and borrowing

```bash
layout section-01-fundamentals/unit-03-ownership-borrowing 2 3
expect $'words: 2\ninput: hello Rust' run 03 borrowed_words
expect 'Hello, Rust!' run 03 mutable_string
```

### Phase 04 — Structs, enums, and methods

```bash
layout section-01-fundamentals/unit-04-structs-enums-methods 1 2
expect $'available: None\nchecked out: Some("Ada")\navailable: None' run 04 library_book
```

### Phase 05 — Collections and strings

```bash
layout section-01-fundamentals/unit-05-collections-strings 2 2
expect $'bytes: 5\nscalar values: 4' run 05 unicode_lengths
expect $'café: 1\npear: 2' run 05 word_counter
```

### Phase 06 — Errors and file I/O

```bash
unit=section-01-fundamentals/unit-06-errors-file-io
layout "$unit" 1 2
expect 'Rust is fun' run 06 file_search Rust "$unit/fixtures/search.txt"
expect '' run 06 file_search missing "$unit/fixtures/search.txt"
rejects usage: run 06 file_search
rejects 'empty needle' run 06 file_search '' "$unit/fixtures/search.txt"
rejects missing.txt run 06 file_search Rust "$unit/fixtures/missing.txt"
```

### Phase 07 — Modules and crates

```bash
unit=section-02-maintainable-rust/unit-07-modules-crates
layout "$unit" 1 2
expect 'Rust is fun' run 07 search_cli Rust "$unit/fixtures/search.txt"
rejects missing.txt run 07 search_cli Rust "$unit/fixtures/missing.txt"
```

### Phase 08 — Tests and documentation

```bash
layout section-02-maintainable-rust/unit-08-tests-documentation 1 2
expect 2 run 08 count_matches
cargo test -p rust-unit-08
```

Cargo must pass the unit, integration, and doc tests; the integration test asserts `Err(EmptyPattern)`.

### Phase 09 — Generics and traits

```bash
layout section-02-maintainable-rust/unit-09-generics-traits 1 2
expect 'matches=2' run 09 report_formats text
expect '{"matches":2}' run 09 report_formats json
rejects 'expected text or json' run 09 report_formats xml
```

### Phase 10 — Lifetimes

```bash
layout section-02-maintainable-rust/unit-10-lifetimes 1 2
expect 'name: Rust' run 10 borrowed_pair name=Rust
rejects 'expected key=value' run 10 borrowed_pair name
rejects 'expected key=value' run 10 borrowed_pair name=
rejects 'expected key=value' run 10 borrowed_pair =Rust
```

### Phase 11 — Closures and iterators

```bash
layout section-02-maintainable-rust/unit-11-closures-iterators 2 2
expect $'loop: [4, 8]\niterator: [4, 8]' run 11 loop_and_iterator
expect '[4, 7]' run 11 closure_capture
```

### Phase 12 — Smart pointers

```bash
layout section-02-maintainable-rust/unit-12-smart-pointers 1 2
expect 20 run 12 boxed_expression
```

### Phase 13 — Threads and synchronization

```bash
unit=section-03-production-rust/unit-13-threads-synchronization
layout "$unit" 1 2
expect $'sequential: 5\nparallel: 5' \
    run 13 parallel_words "$unit/fixtures/first.txt" "$unit/fixtures/second.txt"
rejects missing.txt run 13 parallel_words "$unit/fixtures/first.txt" "$unit/fixtures/missing.txt"
```

### Phase 14 — Async Rust

```bash
layout section-03-production-rust/unit-14-async-rust 1 2
expect $'fast/1: 1\nstall: timeout\nfast/3: 3\npeak pending: 2' run 14 bounded_fetch
```

### Phase 15 — Configuration and observability

```bash
unit=section-03-production-rust/unit-15-config-observability
layout "$unit" 1 2
expect 'port=8080' run 15 app_config
expect 'port=8000' run 15 app_config --config "$unit/fixtures/config.json"
expect 'port=9000' run 15 app_config --config "$unit/fixtures/config.json" --port 9000
rejects 'unsupported config version' run 15 app_config \
    --config "$unit/fixtures/unsupported.json" --port 9000
rejects 'invalid port' run 15 app_config --port 0
```

### Phase 16 — Performance and API design

```bash
layout section-03-production-rust/unit-16-performance-api-design 1 2
cargo run --quiet --release -p rust-unit-16 --bin trim_benchmark
```

Expect `bytes per pass: 18` plus two timings. Assert allocating and borrowed results agree before reporting timings; do not require a speedup.

### Phase 17 — Macros

```bash
layout section-04-specialization/unit-17-macros 1 2
expect 'all cases passed' run 17 table_assertions
```

### Phase 18 — Unsafe Rust and FFI

```bash
layout section-04-specialization/unit-18-unsafe-ffi 2 2
expect $'-7: Some(7)\nMIN: None' run 18 checked_c_abs
expect $'[10, 2, 3, 40]\nout of bounds: rejected' run 18 split_mut
```

### Phase 19 — Specialization project

```bash
layout section-04-specialization/unit-19-specialization 1 2
cargo test -p rust-unit-19 --test catalog_http
```

Send real loopback requests and assert status and body for 200 (`/items/1`) and 404 (`/items/999`), plus status 400 (`/items/oops`).

### Phase 20 — Maintenance and contribution

```bash
layout section-04-specialization/unit-20-maintenance-contribution 1 2
expect '2..4' run 20 pagination_demo
cargo test -p rust-unit-20 --test pagination_regression
```

Assert all three specified ranges, including `usize::MAX`. Report the unit-phase checks that passed or could not run; do not imply learner exercises were solved.

## Assumptions & contingencies

- Lesson text is in English. Markdown is the default for theory, questions, and tutorials; Rust comments explain local code or invariants. No prerequisite beyond normal computer use for Unit 01.
- Each unit completes its own phase in one shared workspace. The four study sections arrange material only. The user can open any unit directly; documentation examples assume commands are issued from the root.
- Use the existing stable toolchain. If normal registry fetch fails, retry with `CARGO_NET_OFFLINE=true`. If a required dependency is absent, finish that unit’s layout checkpoint and record the unavailable runtime proof before moving to the next phase. For each affected std-only unit, copy that unit directory and the root README into a temporary directory outside the working tree, preserve the section-relative unit path, and create a temporary workspace manifest listing only that copied unit. Run its scoped check offline there before advancing. Keep the delivered workspace intact. If loopback is blocked, try normal foreground execution and otherwise report the affected check without claiming it passed. Do not run Miri against the native FFI example; the ordinary C-call check is the required proof.
