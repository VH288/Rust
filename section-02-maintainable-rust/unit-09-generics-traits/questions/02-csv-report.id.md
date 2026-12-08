# Latihan 02 — Tambahkan pemformat laporan CSV

[English](02-csv-report.md)

Mulailah dari [`report_formats.rs`](../src/bin/report_formats.rs). Tambahkan implementasi `ReportFormat` yang ketiga dan pilih implementasi itu jika argumen baris perintahnya `csv`.

Jalankan `cargo run -p rust-unit-09 --bin report_formats -- csv` dari akar kurikulum. Keluarannya harus berupa baris judul `matches`, diikuti baris berisi `2`. Kedua baris harus diakhiri dengan karakter baris baru, tanpa baris kosong tambahan. Format `text` dan `json` harus tetap menghasilkan keluaran semula.
