# Practice 02 — Add a CSV report formatter

Start with [`report_formats.rs`](../src/bin/report_formats.rs). Add a third `ReportFormat` implementation and select it when the command-line argument is `csv`.

Run `cargo run -p rust-unit-09 --bin report_formats -- csv` from the curriculum root. The output should be a header line `matches` followed by a row `2`. Both lines must end in a newline, with no extra blank line. The `text` and `json` formats should still produce their original output.
